using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Windows.Forms;
using NAudio.CoreAudioApi;
using NAudio.Wave;

namespace MultiAudio;

internal sealed class MainForm : Form
{
    private readonly CheckedListBox outputList = new();
    private readonly Label fileLabel = new();
    private readonly Label statusLabel = new();
    private readonly Button refreshButton = new();
    private readonly Button chooseButton = new();
    private readonly Button playButton = new();
    private readonly Button pauseButton = new();
    private readonly Button stopButton = new();
    private readonly System.Windows.Forms.Timer feedTimer = new();
    private readonly MMDeviceEnumerator deviceEnumerator = new();
    private readonly List<MMDevice> devices = new();
    private readonly List<OutputSession> outputs = new();

    private AudioFileReader? reader;
    private string? selectedFile;
    private bool sourceEnded;
    private DateTime? endDetectedAt;

    public MainForm()
    {
        Text = "MultiAudio — play to multiple speakers";
        MinimumSize = new Size(540, 420);
        StartPosition = FormStartPosition.CenterScreen;

        var root = new TableLayoutPanel
        {
            Dock = DockStyle.Fill,
            Padding = new Padding(12),
            ColumnCount = 1,
            RowCount = 5,
        };
        root.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        root.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
        root.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        root.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        root.RowStyles.Add(new RowStyle(SizeType.AutoSize));

        var intro = new Label
        {
            AutoSize = true,
            Text = "Select every speaker you want to use, then choose an audio file.",
            Padding = new Padding(0, 0, 0, 8),
        };
        root.Controls.Add(intro, 0, 0);

        outputList.Dock = DockStyle.Fill;
        outputList.CheckOnClick = true;
        root.Controls.Add(outputList, 0, 1);

        var deviceButtons = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill };
        refreshButton.Text = "Refresh devices";
        refreshButton.AutoSize = true;
        refreshButton.Click += (_, _) => RefreshDevices();
        deviceButtons.Controls.Add(refreshButton);
        root.Controls.Add(deviceButtons, 0, 2);

        var fileRow = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill, Padding = new Padding(0, 8, 0, 4) };
        chooseButton.Text = "Choose audio file…";
        chooseButton.AutoSize = true;
        chooseButton.Click += (_, _) => ChooseFile();
        fileLabel.AutoSize = true;
        fileLabel.Text = "No file selected";
        fileLabel.Margin = new Padding(8, 7, 0, 0);
        fileRow.Controls.Add(chooseButton);
        fileRow.Controls.Add(fileLabel);
        root.Controls.Add(fileRow, 0, 3);

        var playbackRow = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill };
        playButton.Text = "Play";
        pauseButton.Text = "Pause";
        stopButton.Text = "Stop";
        foreach (var button in new[] { playButton, pauseButton, stopButton })
        {
            button.AutoSize = true;
            playbackRow.Controls.Add(button);
        }
        playButton.Click += (_, _) => StartPlayback();
        pauseButton.Click += (_, _) => TogglePause();
        stopButton.Click += (_, _) => StopPlayback();
        root.Controls.Add(playbackRow, 0, 4);

        var shell = new TableLayoutPanel
        {
            Dock = DockStyle.Fill,
            RowCount = 2,
            ColumnCount = 1,
        };
        shell.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
        shell.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        shell.Controls.Add(root, 0, 0);
        statusLabel.AutoSize = true;
        statusLabel.Dock = DockStyle.Fill;
        statusLabel.Padding = new Padding(12, 4, 12, 10);
        statusLabel.Text = "Ready";
        shell.Controls.Add(statusLabel, 0, 1);
        Controls.Add(shell);

        feedTimer.Interval = 20;
        feedTimer.Tick += (_, _) => FeedPlayback();
        FormClosing += (_, _) => Cleanup();
        RefreshDevices();
    }

    private void RefreshDevices()
    {
        StopPlayback();
        outputList.Items.Clear();
        foreach (var device in devices)
            device.Dispose();
        devices.Clear();

        try
        {
            devices.AddRange(deviceEnumerator.EnumerateAudioEndPoints(DataFlow.Render, DeviceState.Active));
            foreach (var device in devices)
                outputList.Items.Add($"{device.FriendlyName} ({device.DataFlow})", false);
            statusLabel.Text = devices.Count == 0 ? "No active audio output devices found." : "Check one or more output devices.";
        }
        catch (Exception ex)
        {
            statusLabel.Text = $"Could not list audio devices: {ex.Message}";
        }
    }

    private void ChooseFile()
    {
        using var dialog = new OpenFileDialog
        {
            Title = "Choose audio to play",
            Filter = "Audio files|*.wav;*.mp3;*.aiff;*.aif;*.wma;*.mp4;*.m4a|All files|*.*",
            CheckFileExists = true,
        };
        if (dialog.ShowDialog(this) != DialogResult.OK)
            return;

        StopPlayback();
        selectedFile = dialog.FileName;
        fileLabel.Text = Path.GetFileName(selectedFile);
        statusLabel.Text = "Ready to play.";
    }

    private void StartPlayback()
    {
        if (string.IsNullOrWhiteSpace(selectedFile) || !File.Exists(selectedFile))
        {
            statusLabel.Text = "Choose an audio file first.";
            return;
        }

        var selectedDevices = outputList.CheckedIndices.Cast<int>().ToArray();
        if (selectedDevices.Length == 0)
        {
            statusLabel.Text = "Check at least one output device.";
            return;
        }

        StopPlayback();
        try
        {
            reader = new AudioFileReader(selectedFile);
            foreach (var index in selectedDevices)
            {
                var device = devices[index];
                var buffer = new BufferedWaveProvider(reader.WaveFormat)
                {
                    BufferDuration = TimeSpan.FromSeconds(2),
                    DiscardOnBufferOverflow = true,
                    ReadFully = true,
                };
                var output = new WasapiOut(device, AudioClientShareMode.Shared, true, 100);
                output.Init(buffer);
                outputs.Add(new OutputSession(buffer, output));
            }

            sourceEnded = false;
            endDetectedAt = null;
            FeedFor(TimeSpan.FromMilliseconds(500));
            foreach (var output in outputs)
                output.Output.Play();
            feedTimer.Start();
            statusLabel.Text = $"Playing to {outputs.Count} output device(s).";
        }
        catch (Exception ex)
        {
            StopPlayback();
            statusLabel.Text = $"Could not start playback: {ex.Message}";
        }
    }

    private void TogglePause()
    {
        if (outputs.Count == 0)
            return;

        if (feedTimer.Enabled)
        {
            feedTimer.Stop();
            foreach (var output in outputs)
                output.Output.Pause();
            statusLabel.Text = "Paused.";
        }
        else
        {
            foreach (var output in outputs)
                output.Output.Play();
            feedTimer.Start();
            statusLabel.Text = "Playing.";
        }
    }

    private void FeedPlayback()
    {
        if (reader is null)
            return;

        FeedFor(TimeSpan.FromMilliseconds(20));
        if (!sourceEnded)
            return;

        endDetectedAt ??= DateTime.UtcNow;
        var buffersDrained = outputs.All(output => output.Buffer.BufferedBytes == 0);
        // Allow audio already handed to the Windows audio engine to finish as well.
        if (buffersDrained && DateTime.UtcNow - endDetectedAt.Value > TimeSpan.FromMilliseconds(500))
        {
            StopPlayback();
            statusLabel.Text = "Playback finished.";
        }
    }

    private void FeedFor(TimeSpan duration)
    {
        if (reader is null || sourceEnded)
            return;

        var bytesRemaining = (int)(reader.WaveFormat.AverageBytesPerSecond * duration.TotalSeconds);
        var blockAlign = reader.WaveFormat.BlockAlign;
        bytesRemaining -= bytesRemaining % blockAlign;
        var chunk = new byte[Math.Max(blockAlign, Math.Min(bytesRemaining, 64 * 1024))];

        while (bytesRemaining > 0 && !sourceEnded)
        {
            var requested = Math.Min(bytesRemaining, chunk.Length);
            requested -= requested % blockAlign;
            if (requested == 0)
                break;

            var read = reader.Read(chunk, 0, requested);
            if (read == 0)
            {
                sourceEnded = true;
                break;
            }

            foreach (var output in outputs)
                output.Buffer.AddSamples(chunk, 0, read);
            bytesRemaining -= read;
        }
    }

    private void StopPlayback()
    {
        feedTimer.Stop();
        foreach (var output in outputs)
        {
            try { output.Output.Stop(); } catch { /* Device may have disconnected. */ }
            output.Output.Dispose();
        }
        outputs.Clear();
        reader?.Dispose();
        reader = null;
        sourceEnded = false;
        endDetectedAt = null;
    }

    private void Cleanup()
    {
        StopPlayback();
        foreach (var device in devices)
            device.Dispose();
        devices.Clear();
        deviceEnumerator.Dispose();
        feedTimer.Dispose();
    }

    private sealed record OutputSession(BufferedWaveProvider Buffer, WasapiOut Output);
}
