using System.IO;
using System.Runtime.Serialization.Json;
using System.Text;

namespace DesktopOrganizer.Core
{
    internal static class Json
    {
        /// <summary>Reads UTF-8 JSON with or without a byte-order mark (Notepad and PowerShell 5 both write one).</summary>
        public static T Read<T>(string path)
        {
            byte[] bytes = Encoding.UTF8.GetBytes(File.ReadAllText(path, Encoding.UTF8).TrimStart('﻿'));
            using (var stream = new MemoryStream(bytes))
                return (T)new DataContractJsonSerializer(typeof(T)).ReadObject(stream);
        }

        /// <summary>Writes indented UTF-8 JSON via a temp file so a crash never leaves a half-written file.</summary>
        public static void Write<T>(string path, T value)
        {
            Directory.CreateDirectory(Path.GetDirectoryName(Path.GetFullPath(path)));
            string temp = path + ".tmp";
            using (var stream = File.Create(temp))
            using (var writer = JsonReaderWriterFactory.CreateJsonWriter(stream, new UTF8Encoding(false), false, true, "  "))
            {
                new DataContractJsonSerializer(typeof(T)).WriteObject(writer, value);
                writer.Flush();
            }
            if (File.Exists(path)) File.Replace(temp, path, null);
            else File.Move(temp, path);
        }
    }
}
